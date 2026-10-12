package Game.System.Battle
{
   import Game.System.StatDef.*;
   import flash.events.Event;
   import flash.events.MouseEvent;
   
   public class PlayerSpell
   {
      
      private var mGF:*;
      
      private var bSys:*;
      
      private var icoClip:*;
      
      private var id:int = 0;
      
      private var name_id:String = "";
      
      private var name_str:String = "";
      
      private var desc:String = "";
      
      private var mana_cost:int = 0;
      
      private var flag_pos_x:int = 100;
      
      private var _selected:Boolean = false;
      
      public function PlayerSpell(param1:*, param2:*, param3:*)
      {
         super();
         this.mGF = param1;
         this.bSys = param2;
         this.icoClip = param3;
         this.icoClip.visible = false;
         this.icoClip.select.visible = false;
         this.name_id = "";
         this.mana_cost = 0;
      }
      
      public function destroy() : *
      {
         this.icoClip.visible = false;
         this.icoClip.removeEventListener(MouseEvent.CLICK,this.eventClick);
         this.icoClip.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         this.icoClip = null;
         this.bSys = null;
         this.mGF = null;
      }
      
      public function cmdSet(param1:int = 0) : *
      {
         this.id = 0;
         this.name_id = "";
         this.mana_cost = 0;
         this.cmdSelect(false);
         this.icoClip.visible = false;
         this.icoClip.removeEventListener(MouseEvent.CLICK,this.eventClick);
         this.icoClip.removeEventListener(MouseEvent.MOUSE_OVER,this.eventOver);
         this.icoClip.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         var _loc2_:* = new CharAbilityStat(param1);
         if(Boolean(_loc2_.isSpellType()) || Boolean(_loc2_.isBuildType()))
         {
            this.id = _loc2_.id;
            this.name_id = _loc2_.name_id;
            this.name_str = _loc2_.name_str;
            this.desc = _loc2_.desc;
            this.mana_cost = _loc2_.spell_manacost;
            this.icoClip.mana.htmlText = String(this.mana_cost);
            this.icoClip.icon.gotoAndStop(this.id);
            this.icoClip.visible = true;
            this.icoClip.addEventListener(MouseEvent.CLICK,this.eventClick,false,0,true);
            this.icoClip.addEventListener(MouseEvent.MOUSE_OVER,this.eventOver,false,0,true);
            this.icoClip.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
            trace("SPELL ID " + param1 + " NAME " + this.name_id);
         }
      }
      
      public function isSelected() : Boolean
      {
         return this._selected;
      }
      
      public function getTotalPlayerBuilding() : int
      {
         var _loc2_:* = undefined;
         var _loc1_:int = 0;
         var _loc3_:int = 0;
         var _loc4_:* = this.mGF.contUNIT.numChildren;
         _loc3_ = 0;
         while(_loc3_ < _loc4_)
         {
            _loc2_ = this.mGF.contUNIT.getChildAt(_loc3_);
            if(Boolean(_loc2_.isAlignmentAs("ally")) && Boolean(_loc2_.isTypeAs("object")))
            {
               _loc1_++;
            }
            _loc3_++;
         }
         return _loc1_;
      }
      
      public function cmdSelect(param1:Boolean = true) : *
      {
         this._selected = param1;
         this.icoClip.select.visible = this._selected;
      }
      
      public function cmdExecute(param1:int = 0) : *
      {
         var _loc2_:* = undefined;
         if(this._selected)
         {
            _loc2_ = new CharAbilityStat(this.id);
            if(_loc2_.isBuildType())
            {
               if(this.getTotalPlayerBuilding() < 4)
               {
                  this.bSys.spellMgr.summonSpell(this.name_id,param1);
                  this.bSys.playerMgr.setMana(-this.mana_cost);
               }
               else
               {
                  this.mGF.utilMgr.messagePop("max building = 4!!");
               }
            }
            else
            {
               this.bSys.spellMgr.summonSpell(this.name_id,param1);
               this.bSys.playerMgr.setMana(-this.mana_cost);
            }
         }
         this.cmdSelect(false);
      }
      
      private function eventClick(param1:MouseEvent) : void
      {
         if(this._selected)
         {
            this.cmdSelect(false);
            this.bSys.playerMgr.removeCursor();
         }
         else
         {
            this.bSys.playerMgr.deSelectAllSpell();
            if(this.bSys.playerMgr.getMana() >= this.mana_cost)
            {
               this.cmdSelect(true);
               this.bSys.playerMgr.showCursor("spell");
            }
         }
      }
      
      private function eventOver(param1:MouseEvent) : void
      {
         if(this.name_id != "")
         {
            this.mGF.utilMgr.messagePop("[" + this.name_str + "] " + this.desc,60);
         }
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(this.mGF.isPaused)
         {
            return;
         }
         if(this.icoClip.visible)
         {
            if(this.bSys.playerMgr.getMana() < this.mana_cost)
            {
               this.icoClip.icon.alpha = 0.5;
            }
            else
            {
               this.icoClip.icon.alpha = 1;
            }
         }
      }
   }
}

