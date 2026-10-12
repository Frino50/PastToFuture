package Game.Interface
{
   import flash.display.MovieClip;
   import flash.display.SimpleButton;
   import flash.events.Event;
   import flash.events.MouseEvent;
   
   public class CoverHeroSelect extends MovieClip
   {
      
      public var btn_erase:SimpleButton;
      
      public var btn_back:SimpleButton;
      
      public var heroes_2:MovieClip;
      
      public var btn_start:SimpleButton;
      
      public var heroes_3:MovieClip;
      
      public var heroes_1:MovieClip;
      
      private var mGF:*;
      
      private var dispCont:*;
      
      private var saveName01:String = "EW5_SAVE_01";
      
      private var saveName02:String = "EW5_SAVE_02";
      
      private var saveName03:String = "EW5_SAVE_03";
      
      private var saveName:String = "";
      
      private var heroID:int = 1;
      
      private var confirmErase:* = null;
      
      public function CoverHeroSelect()
      {
         super();
      }
      
      public function init(param1:*) : *
      {
         this.mGF = param1;
         this.dispCont = this.mGF.contMENU;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = 0;
         this.y = 0;
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
         this.btn_back.addEventListener(MouseEvent.CLICK,this.backClick,false,0,true);
         this.btn_erase.addEventListener(MouseEvent.CLICK,this.eraseClick,false,0,true);
         this.btn_start.addEventListener(MouseEvent.CLICK,this.startClick,false,0,true);
         this.heroes_1.addEventListener(MouseEvent.CLICK,this.heroes1Click,false,0,true);
         this.heroes_2.addEventListener(MouseEvent.CLICK,this.heroes2Click,false,0,true);
         this.heroes_3.addEventListener(MouseEvent.CLICK,this.heroes3Click,false,0,true);
         this.heroes_1.buttonMode = true;
         this.heroes_2.buttonMode = true;
         this.heroes_3.buttonMode = true;
         this.heroes_1.gotoAndStop(1);
         this.heroes_2.gotoAndStop(1);
         this.heroes_3.gotoAndStop(1);
         this.btn_start.visible = false;
         this.btn_erase.visible = false;
         this.heroes_1.stat.htmlText = String("");
         this.heroes_2.stat.htmlText = String("");
         this.heroes_3.stat.htmlText = String("");
         this.confirmErase = this.mGF.utilMgr.confirmDialogYesNo("Confirmation","Delete data ?");
         trace("init select ... ok !");
      }
      
      public function destroy() : *
      {
         if(this.confirmErase)
         {
            this.confirmErase.destroy();
         }
         this.confirmErase = null;
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         this.btn_back.removeEventListener(MouseEvent.CLICK,this.backClick);
         this.btn_erase.removeEventListener(MouseEvent.CLICK,this.eraseClick);
         this.btn_start.removeEventListener(MouseEvent.CLICK,this.startClick);
         this.heroes_1.removeEventListener(MouseEvent.CLICK,this.heroes1Click);
         this.heroes_2.removeEventListener(MouseEvent.CLICK,this.heroes2Click);
         this.heroes_3.removeEventListener(MouseEvent.CLICK,this.heroes3Click);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.mGF = null;
         trace("destroy credit ... ok !");
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(this.confirmErase.isOk())
         {
            this.mGF.datMgr.deleteData();
            this.heroes_1.buttonMode = true;
            this.heroes_2.buttonMode = true;
            this.heroes_3.buttonMode = true;
            this.heroes_1.gotoAndStop(1);
            this.heroes_2.gotoAndStop(1);
            this.heroes_3.gotoAndStop(1);
            this.btn_start.visible = false;
            this.btn_erase.visible = false;
            this.heroes_1.stat.htmlText = String("");
            this.heroes_2.stat.htmlText = String("");
            this.heroes_3.stat.htmlText = String("");
         }
      }
      
      private function backClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new cover_mc();
         _loc2_.init(this.mGF);
         this.destroy();
      }
      
      private function eraseClick(param1:MouseEvent) : void
      {
         this.confirmErase.showDialog();
      }
      
      private function startClick(param1:MouseEvent) : void
      {
         var _loc3_:* = undefined;
         if(this.btn_erase.visible == false)
         {
            if(this.mGF.datMgr.hero_select_id == 1)
            {
               this.mGF.datMgr.unit_equip1_id = 10;
               this.mGF.datMgr.unit_equip2_id = 11;
               this.mGF.datMgr.unitSetValue(this.mGF.datMgr.unit_equip1_id,"stat",2);
               this.mGF.datMgr.unitSetValue(this.mGF.datMgr.unit_equip2_id,"stat",2);
            }
            else if(this.mGF.datMgr.hero_select_id == 2)
            {
               this.mGF.datMgr.unit_equip1_id = 18;
               this.mGF.datMgr.unit_equip2_id = 16;
               this.mGF.datMgr.unitSetValue(this.mGF.datMgr.unit_equip1_id,"stat",2);
               this.mGF.datMgr.unitSetValue(this.mGF.datMgr.unit_equip2_id,"stat",2);
            }
            else if(this.mGF.datMgr.hero_select_id == 3)
            {
               this.mGF.datMgr.unit_equip1_id = 20;
               this.mGF.datMgr.unit_equip2_id = 27;
               this.mGF.datMgr.unitSetValue(this.mGF.datMgr.unit_equip1_id,"stat",2);
               this.mGF.datMgr.unitSetValue(this.mGF.datMgr.unit_equip2_id,"stat",2);
            }
         }
         this.mGF.soundMgr.playBgmWorld();
         var _loc2_:* = new worldmap_mc();
         _loc2_.init(this.mGF);
         if(this.btn_erase.visible == false)
         {
            if(this.mGF.datMgr.hero_select_id == 1)
            {
               _loc3_ = new prologue_hero1_mc();
            }
            else if(this.mGF.datMgr.hero_select_id == 2)
            {
               _loc3_ = new prologue_hero2_mc();
            }
            else
            {
               _loc3_ = new prologue_hero3_mc();
            }
            _loc3_.init(this.mGF);
         }
         this.destroy();
      }
      
      private function heroes1Click(param1:MouseEvent) : void
      {
         this.heroes_1.gotoAndStop(1);
         this.heroes_2.gotoAndStop(1);
         this.heroes_3.gotoAndStop(1);
         this.btn_start.visible = true;
         this.heroes_1.gotoAndStop(2);
         this.btn_erase.visible = false;
         this.mGF.datMgr.saveFileName = this.saveName01;
         this.mGF.datMgr.hero_select_id = 1;
         this.heroes_1.stat.htmlText = String("");
         this.heroes_2.stat.htmlText = String("");
         this.heroes_3.stat.htmlText = String("");
         if(this.mGF.datMgr.loadData())
         {
            this.btn_erase.visible = true;
            this.heroes_1.stat.htmlText = String("Progress " + this.mGF.datMgr.getStageClear() + " %");
         }
         else
         {
            this.mGF.datMgr.resetGameData();
         }
         this.mGF.soundMgr.playBgmHeroTheme1();
      }
      
      private function heroes2Click(param1:MouseEvent) : void
      {
         this.heroes_1.gotoAndStop(1);
         this.heroes_2.gotoAndStop(1);
         this.heroes_3.gotoAndStop(1);
         this.btn_start.visible = true;
         this.heroes_2.gotoAndStop(2);
         this.btn_erase.visible = false;
         this.mGF.datMgr.saveFileName = this.saveName02;
         this.mGF.datMgr.hero_select_id = 2;
         this.heroes_1.stat.htmlText = String("");
         this.heroes_2.stat.htmlText = String("");
         this.heroes_3.stat.htmlText = String("");
         if(this.mGF.datMgr.loadData())
         {
            this.btn_erase.visible = true;
            this.heroes_2.stat.htmlText = String("Progress " + this.mGF.datMgr.getStageClear() + " %");
         }
         else
         {
            this.mGF.datMgr.resetGameData();
         }
         this.mGF.soundMgr.playBgmHeroTheme2();
      }
      
      private function heroes3Click(param1:MouseEvent) : void
      {
         this.heroes_1.gotoAndStop(1);
         this.heroes_2.gotoAndStop(1);
         this.heroes_3.gotoAndStop(1);
         this.heroes_3.gotoAndStop(2);
         this.btn_start.visible = true;
         this.btn_erase.visible = false;
         this.mGF.datMgr.saveFileName = this.saveName03;
         this.mGF.datMgr.hero_select_id = 3;
         this.heroes_1.stat.htmlText = String("");
         this.heroes_2.stat.htmlText = String("");
         this.heroes_3.stat.htmlText = String("");
         if(this.mGF.datMgr.loadData())
         {
            this.btn_erase.visible = true;
            this.heroes_3.stat.htmlText = String("Progress " + this.mGF.datMgr.getStageClear() + " %");
         }
         else
         {
            this.mGF.datMgr.resetGameData();
         }
         this.mGF.soundMgr.playBgmHeroTheme3();
      }
   }
}

