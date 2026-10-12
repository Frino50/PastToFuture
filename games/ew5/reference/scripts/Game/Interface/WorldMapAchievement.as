package Game.Interface
{
   import flash.display.MovieClip;
   import flash.display.SimpleButton;
   import flash.events.MouseEvent;
   import flash.text.TextField;
   
   public class WorldMapAchievement extends MovieClip
   {
      
      public var btn_back:SimpleButton;
      
      public var slot1:MovieClip;
      
      public var slot2:MovieClip;
      
      public var slot3:MovieClip;
      
      public var slot10:MovieClip;
      
      public var slot4:MovieClip;
      
      public var slot5:MovieClip;
      
      public var slot6:MovieClip;
      
      public var slot7:MovieClip;
      
      public var slot8:MovieClip;
      
      public var info:TextField;
      
      public var slot9:MovieClip;
      
      private var mGF:*;
      
      private var dispCont:*;
      
      private var slotSelect:int = 0;
      
      public function WorldMapAchievement()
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
         this.btn_back.addEventListener(MouseEvent.CLICK,this.closeClick,false,0,true);
         this.slot1.addEventListener(MouseEvent.CLICK,this.slot1Click,false,0,true);
         this.slot2.addEventListener(MouseEvent.CLICK,this.slot2Click,false,0,true);
         this.slot3.addEventListener(MouseEvent.CLICK,this.slot3Click,false,0,true);
         this.slot4.addEventListener(MouseEvent.CLICK,this.slot4Click,false,0,true);
         this.slot5.addEventListener(MouseEvent.CLICK,this.slot5Click,false,0,true);
         this.slot6.addEventListener(MouseEvent.CLICK,this.slot6Click,false,0,true);
         this.slot7.addEventListener(MouseEvent.CLICK,this.slot7Click,false,0,true);
         this.slot8.addEventListener(MouseEvent.CLICK,this.slot8Click,false,0,true);
         this.slot9.addEventListener(MouseEvent.CLICK,this.slot9Click,false,0,true);
         this.slot10.addEventListener(MouseEvent.CLICK,this.slot10Click,false,0,true);
         trace("init achievement ... ok !");
         this.updateView();
      }
      
      public function destroy() : *
      {
         this.btn_back.removeEventListener(MouseEvent.CLICK,this.closeClick);
         this.slot1.removeEventListener(MouseEvent.CLICK,this.slot1Click);
         this.slot2.removeEventListener(MouseEvent.CLICK,this.slot2Click);
         this.slot3.removeEventListener(MouseEvent.CLICK,this.slot3Click);
         this.slot4.removeEventListener(MouseEvent.CLICK,this.slot4Click);
         this.slot5.removeEventListener(MouseEvent.CLICK,this.slot5Click);
         this.slot6.removeEventListener(MouseEvent.CLICK,this.slot6Click);
         this.slot7.removeEventListener(MouseEvent.CLICK,this.slot7Click);
         this.slot8.removeEventListener(MouseEvent.CLICK,this.slot8Click);
         this.slot9.removeEventListener(MouseEvent.CLICK,this.slot9Click);
         this.slot10.removeEventListener(MouseEvent.CLICK,this.slot10Click);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.mGF = null;
         trace("destroy achievement ... ok !");
      }
      
      private function updateView() : *
      {
         this.slot1.icon.gotoAndStop(1);
         this.slot2.icon.gotoAndStop(2);
         this.slot3.icon.gotoAndStop(3);
         this.slot4.icon.gotoAndStop(4);
         this.slot5.icon.gotoAndStop(5);
         this.slot6.icon.gotoAndStop(6);
         this.slot7.icon.gotoAndStop(7);
         this.slot8.icon.gotoAndStop(8);
         this.slot9.icon.gotoAndStop(9);
         this.slot10.icon.gotoAndStop(10);
         this.slot1.select.buttonMode = true;
         this.slot2.select.buttonMode = true;
         this.slot3.select.buttonMode = true;
         this.slot4.select.buttonMode = true;
         this.slot5.select.buttonMode = true;
         this.slot6.select.buttonMode = true;
         this.slot7.select.buttonMode = true;
         this.slot8.select.buttonMode = true;
         this.slot9.select.buttonMode = true;
         this.slot10.select.buttonMode = true;
         this.slot1.select.visible = false;
         this.slot2.select.visible = false;
         this.slot3.select.visible = false;
         this.slot4.select.visible = false;
         this.slot5.select.visible = false;
         this.slot6.select.visible = false;
         this.slot7.select.visible = false;
         this.slot8.select.visible = false;
         this.slot9.select.visible = false;
         this.slot10.select.visible = false;
         this.info.htmlText = String("");
         if(this.slotSelect == 1)
         {
            this.slot1.select.visible = true;
            this.info.htmlText = String("Perservering Warrior - Beat half of normal stages \nReward : Portable Mjolnir");
         }
         else if(this.slotSelect == 2)
         {
            this.slot2.select.visible = true;
            this.info.htmlText = String("Ruler of the Worlds - Beat all normal stages \nReward : Phoenix Badge");
         }
         else if(this.slotSelect == 3)
         {
            this.slot3.select.visible = true;
            this.info.htmlText = String("Complete Conquest - Beat all extra stages \nReward : Unlock Black Dragon");
         }
         else if(this.slotSelect == 4)
         {
            this.slot4.select.visible = true;
            this.info.htmlText = String("Glorious Achievement - Beat all trial stages \nReward : Unlock Lord Of Hell");
         }
         else if(this.slotSelect == 5)
         {
            this.slot5.select.visible = true;
            this.info.htmlText = String("The Doombringer - Slay 5000 Units (kills " + this.mGF.datMgr.total_kill + ") \nReward : Unlock White Tiger");
         }
         else if(this.slotSelect == 6)
         {
            this.slot6.select.visible = true;
            this.info.htmlText = String("Living Deity - Complete All Hero Upgrade \nReward : Unlock Golem");
         }
         else if(this.slotSelect == 7)
         {
            this.slot7.select.visible = true;
            this.info.htmlText = String("Master of the Wilds - Defeat Goblin Ranger \nReward : Unlock Iron Fortress");
         }
         else if(this.slotSelect == 8)
         {
            this.slot8.select.visible = true;
            this.info.htmlText = String("The Ultimate Foe - Defeat The End Of Hope \nReward : Unlock Inferno");
         }
         else if(this.slotSelect == 9)
         {
            this.slot9.select.visible = true;
            this.info.htmlText = String("Inspiring Hero - Unlock 20 Units \nReward :  Omega Seal");
         }
         else if(this.slotSelect == 10)
         {
            this.slot10.select.visible = true;
            this.info.htmlText = String("Absolute Tyrant - Unlock All Units \nReward : Artlogic\'s Badge");
         }
         this.slot1.icon.alpha = 0.3;
         this.slot2.icon.alpha = 0.3;
         this.slot3.icon.alpha = 0.3;
         this.slot4.icon.alpha = 0.3;
         this.slot5.icon.alpha = 0.3;
         this.slot6.icon.alpha = 0.3;
         this.slot7.icon.alpha = 0.3;
         this.slot8.icon.alpha = 0.3;
         this.slot9.icon.alpha = 0.3;
         this.slot10.icon.alpha = 0.3;
         if(this.mGF.datMgr.achievGetValue(1) > 0)
         {
            this.slot1.icon.alpha = 1;
         }
         if(this.mGF.datMgr.achievGetValue(2) > 0)
         {
            this.slot2.icon.alpha = 1;
         }
         if(this.mGF.datMgr.achievGetValue(3) > 0)
         {
            this.slot3.icon.alpha = 1;
         }
         if(this.mGF.datMgr.achievGetValue(4) > 0)
         {
            this.slot4.icon.alpha = 1;
         }
         if(this.mGF.datMgr.achievGetValue(5) > 0)
         {
            this.slot5.icon.alpha = 1;
         }
         if(this.mGF.datMgr.achievGetValue(6) > 0)
         {
            this.slot6.icon.alpha = 1;
         }
         if(this.mGF.datMgr.achievGetValue(7) > 0)
         {
            this.slot7.icon.alpha = 1;
         }
         if(this.mGF.datMgr.achievGetValue(8) > 0)
         {
            this.slot8.icon.alpha = 1;
         }
         if(this.mGF.datMgr.achievGetValue(9) > 0)
         {
            this.slot9.icon.alpha = 1;
         }
         if(this.mGF.datMgr.achievGetValue(10) > 0)
         {
            this.slot10.icon.alpha = 1;
         }
      }
      
      private function closeClick(param1:MouseEvent) : void
      {
         this.destroy();
      }
      
      private function slot1Click(param1:MouseEvent) : void
      {
         this.slotSelect = 1;
         this.updateView();
      }
      
      private function slot2Click(param1:MouseEvent) : void
      {
         this.slotSelect = 2;
         this.updateView();
      }
      
      private function slot3Click(param1:MouseEvent) : void
      {
         this.slotSelect = 3;
         this.updateView();
      }
      
      private function slot4Click(param1:MouseEvent) : void
      {
         this.slotSelect = 4;
         this.updateView();
      }
      
      private function slot5Click(param1:MouseEvent) : void
      {
         this.slotSelect = 5;
         this.updateView();
      }
      
      private function slot6Click(param1:MouseEvent) : void
      {
         this.slotSelect = 6;
         this.updateView();
      }
      
      private function slot7Click(param1:MouseEvent) : void
      {
         this.slotSelect = 7;
         this.updateView();
      }
      
      private function slot8Click(param1:MouseEvent) : void
      {
         this.slotSelect = 8;
         this.updateView();
      }
      
      private function slot9Click(param1:MouseEvent) : void
      {
         this.slotSelect = 9;
         this.updateView();
      }
      
      private function slot10Click(param1:MouseEvent) : void
      {
         this.slotSelect = 10;
         this.updateView();
      }
   }
}

