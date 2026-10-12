package Game.System.Battle
{
   import Game.System.StatDef.*;
   import flash.events.Event;
   import flash.events.MouseEvent;
   
   public class PlayerUnit
   {
      
      private var mGF:*;
      
      private var bSys:*;
      
      private var icoClip:*;
      
      private var heroClip:*;
      
      private var type:String = "unit";
      
      private var id:int = 0;
      
      private var name_id:String = "";
      
      private var pop_max:int = 0;
      
      private var pop_total:int = 0;
      
      private var spawn_delay:int = 0;
      
      private var group:int = 0;
      
      private var flag_pos_x:int = 100;
      
      private var _selected:Boolean = false;
      
      private var _timer_spawn:int = 0;
      
      public function PlayerUnit(param1:*, param2:*, param3:*, param4:String = "unit", param5:int = 0, param6:int = 0)
      {
         super();
         this.mGF = param1;
         this.bSys = param2;
         this.icoClip = param3;
         this.icoClip.visible = false;
         this.icoClip.select.visible = false;
         this.type = param4;
         this.group = param6;
         var _loc7_:* = new CharTotalStat(param5);
         _loc7_.unlockAbilityPlayer(this.mGF.datMgr);
         this.id = _loc7_.id;
         this.name_id = _loc7_.name_id;
         this.pop_max = _loc7_.pop;
         this.spawn_delay = _loc7_.wait_spawn * 24;
         if(this.name_id != "")
         {
            this.icoClip.visible = true;
            this.icoClip.addEventListener(MouseEvent.CLICK,this.eventClick,false,0,true);
            this.icoClip.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
            this.icoClip.icon.gotoAndStop(this.id);
            if(this.type == "hero")
            {
               this.heroClip = this.bSys.charMgr.createUnitObject("ally",this.name_id,-100,"hero");
               this.heroClip.setGroup(1);
               this.heroClip.commandMove("ally",1,this.flag_pos_x);
            }
            this._timer_spawn = this.spawn_delay;
         }
         trace("uI = " + param5 + " uN = " + this.name_id + " uT = " + this.type);
      }
      
      public function destroy() : *
      {
         trace("DEL CTRL");
         if(this.heroClip)
         {
            if(this.heroClip.isKOED())
            {
               this.icoClip.life.bar.scaleX = 0;
            }
         }
         this.icoClip.removeEventListener(MouseEvent.CLICK,this.eventClick);
         this.icoClip.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         this.icoClip = null;
         this.bSys = null;
         this.mGF = null;
      }
      
      private function getTotalSpawnUnit() : int
      {
         var _loc3_:* = undefined;
         var _loc4_:* = undefined;
         var _loc1_:int = 0;
         var _loc2_:int = int(this.mGF.contUNIT.numChildren);
         _loc4_ = 0;
         while(_loc4_ < _loc2_)
         {
            _loc3_ = this.mGF.contUNIT.getChildAt(_loc4_);
            if(_loc3_.getGroup() == this.group)
            {
               _loc1_++;
            }
            _loc4_++;
         }
         return _loc1_;
      }
      
      public function getSpellList() : *
      {
         this.bSys.playerMgr.showSpellList(this.id);
      }
      
      public function isSelected() : Boolean
      {
         return this._selected;
      }
      
      public function isHeroKOED() : Boolean
      {
         if(this.heroClip)
         {
            if(this.heroClip.isKOED())
            {
               return true;
            }
            return false;
         }
         return true;
      }
      
      public function cmdSelect(param1:Boolean = true) : *
      {
         this._selected = param1;
         this.icoClip.select.visible = this._selected;
      }
      
      public function cmdExecute(param1:int = 0) : *
      {
         var _loc2_:int = 0;
         var _loc3_:* = undefined;
         var _loc4_:* = undefined;
         if(this._selected)
         {
            this.flag_pos_x = param1;
            _loc2_ = int(this.mGF.contUNIT.numChildren);
            _loc4_ = 0;
            while(_loc4_ < _loc2_)
            {
               _loc3_ = this.mGF.contUNIT.getChildAt(_loc4_);
               _loc3_.commandMoveByGroup(this.group,this.flag_pos_x);
               _loc4_++;
            }
         }
         this.cmdSelect(false);
      }
      
      public function cmdForceMove(param1:int = 0) : *
      {
         var _loc3_:* = undefined;
         var _loc4_:* = undefined;
         this.flag_pos_x = param1;
         var _loc2_:int = int(this.mGF.contUNIT.numChildren);
         _loc4_ = 0;
         while(_loc4_ < _loc2_)
         {
            _loc3_ = this.mGF.contUNIT.getChildAt(_loc4_);
            _loc3_.commandMoveByGroup(this.group,this.flag_pos_x);
            _loc4_++;
         }
      }
      
      public function cmdSelectedMove(param1:int = 0) : *
      {
         if(this._selected)
         {
            this.cmdForceMove(param1);
         }
      }
      
      private function eventClick(param1:MouseEvent) : void
      {
         if(this._selected)
         {
            this.cmdSelect(false);
            if(this.bSys.playerMgr.getLastSelected() == false)
            {
               this.bSys.playerMgr.removeCursor();
               this.bSys.playerMgr.showSpellList(0);
            }
         }
         else
         {
            this.cmdSelect(true);
            this.bSys.playerMgr.showCursor("unit");
            this.bSys.playerMgr.showSpellList(this.id);
         }
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(this.mGF.isPaused)
         {
            return;
         }
         if(this.type == "unit")
         {
            if(this.bSys.playerMgr.getStateControl() == "battle")
            {
               this.pop_total = this.getTotalSpawnUnit();
               if(this.pop_total < this.pop_max)
               {
                  this._timer_spawn = Math.max(this._timer_spawn - 1,0);
                  if(this._timer_spawn <= 0)
                  {
                     this._timer_spawn = this.spawn_delay;
                     this.bSys.charMgr.createPlayerUnit("unit",this.name_id,this.flag_pos_x,this.group);
                     trace("pop = " + this.getTotalSpawnUnit() + "/" + this.pop_max);
                  }
               }
            }
         }
         if(this.type == "hero")
         {
            this.bSys.ui.danger.visible = false;
            if(this.heroClip)
            {
               if(this.heroClip.isKOED())
               {
                  this.icoClip.life.bar.scaleX = 0;
               }
               else
               {
                  this.icoClip.life.bar.scaleX = this.heroClip.getLifePercentage();
               }
               if(this.heroClip.getLifePercentage() < 0.4)
               {
                  this.bSys.ui.danger.visible = true;
               }
            }
            else
            {
               this.icoClip.life.bar.scaleX = 0;
            }
         }
         else if(this.type == "unit")
         {
            this.icoClip.total.htmlText = String(this.pop_total + " / " + this.pop_max);
            this.icoClip.spawn.bar.scaleX = (this.spawn_delay - Math.min(this._timer_spawn,this.spawn_delay)) / this.spawn_delay;
         }
      }
   }
}

